//! Controls for global and per-user pipe connection limits.

/// What:
///     `super::*` brings `ConnectionLimits` and `ConnectionSlot` from `connection_limits.rs`
///     into this test file,
///     private names included.
/// Why:
///     The controls build `ConnectionLimits::new(global, per_user)`,
///     acquire slots and drop them
///     to check the global and per-user counters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as connectionLimits from './connection_limits.ts';
/// ```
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

/// Hidden-identity clients take only a small cap and leave an honest user all eight places.
#[test]
fn hidden_identity_clients_take_small_caps_and_leave_honest_places() {
    let limits = ConnectionLimits::new(32, 8);
    let mut untrusted = Vec::new();
    for _ in 0..10 {
        if let Some(slot) = limits.try_acquire("untrusted:alice") {
            untrusted.push(slot);
        }
    }
    assert_eq!(
        untrusted.len(),
        crate::connection_keys::MAX_UNTRUSTED_CLIENTS
    );
    let mut unknown = Vec::new();
    for _ in 0..40 {
        if let Some(slot) = limits.try_acquire(crate::connection_keys::UNIDENTIFIED_KEY) {
            unknown.push(slot);
        }
    }
    assert_eq!(unknown.len(), crate::connection_keys::MAX_UNTRUSTED_CLIENTS);
    let mut honest = Vec::new();
    for _ in 0..8 {
        let slot = limits.try_acquire("alice").expect("honest alice slot");
        honest.push(slot);
    }
    assert!(limits.try_acquire("alice").is_none());
}
