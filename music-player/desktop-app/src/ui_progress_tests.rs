//! Tests for `ui_progress`:
//! a poisoned progress debouncer lock is recovered instead of ending the window thread.

use super::*;

#[test]
fn a_poisoned_progress_debouncer_lock_is_recovered_instead_of_panicking() {
    let debouncer = Mutex::new(ProgressDebouncer::new());
    let poisoned = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _guard = debouncer
            .lock()
            .expect("the fresh debouncer lock is not poisoned");
        panic!("poison the progress debouncer lock");
    }));
    assert!(poisoned.is_err(), "the test poisoned the lock");
    assert!(
        should_surface_progress(
            &debouncer,
            Duration::from_secs(1),
            ProgressUpdateKind::Immediate
        ),
        "the first update after a panic still surfaces"
    );
    assert!(
        !should_surface_progress(
            &debouncer,
            Duration::from_secs(1),
            ProgressUpdateKind::Debounced
        ),
        "the recovered debouncer still keeps its timing state"
    );
}
