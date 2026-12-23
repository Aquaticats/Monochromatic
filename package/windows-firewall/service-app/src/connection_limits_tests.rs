//! Controls for global and per-user pipe connection limits.

/// Everything in the file under test.
use super::*;

/// A refused per-user overflow does not free the slot of the user already holding it.
#[test]
fn per_user_overflow_keeps_counts_exact() {
    let limits = ConnectionLimits::new(8, 1);
    let first = limits.try_acquire("alice");
    assert!(first.is_some());
    assert!(limits.try_acquire("alice").is_none());
    assert!(limits.try_acquire("alice").is_none());
    let other = limits.try_acquire("bob");
    assert!(other.is_some());
    drop(first);
    let again = limits.try_acquire("alice");
    assert!(again.is_some());
}

/// A global overflow for another user does not leak that user's count.
#[test]
fn global_overflow_keeps_user_counts_exact() {
    let limits = ConnectionLimits::new(1, 1);
    let held = limits.try_acquire("alice");
    assert!(held.is_some());
    assert!(limits.try_acquire("bob").is_none());
    drop(held);
    assert!(limits.try_acquire("bob").is_some());
}

/// One user holding their places empties no room needed by another user until the global cap.
#[test]
fn second_user_gets_answer_while_first_holds_places() {
    let limits = ConnectionLimits::new(4, 2);
    let _a1 = limits.try_acquire("alice").expect("first alice slot");
    let _a2 = limits.try_acquire("alice").expect("second alice slot");
    assert!(limits.try_acquire("alice").is_none());
    let bob = limits.try_acquire("bob").expect("bob slot");
    drop(bob);
    drop(_a1);
    drop(_a2);
    assert!(limits.try_acquire("alice").is_some());
}
