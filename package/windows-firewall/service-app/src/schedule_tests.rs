//! Controls for the runtime wake schedule.

/// What:
///     `super::*` brings `WakeInput`,
///     `next_wake_millis` and `MAX_IDLE_WAIT_MILLIS`
///     from `schedule.rs` into this test file,
///     private names included.
/// Why:
///     The controls build a `WakeInput` with due times and check that `next_wake_millis`
///     waits until the nearest one but never longer than `MAX_IDLE_WAIT_MILLIS`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as schedule from './schedule.ts';
/// ```
use super::*;

/// With nothing due the loop waits the maximum idle interval,
/// not one second.
#[test]
fn idle_wait_is_long() {
    let input = WakeInput {
        now: 1_000,
        dirty: false,
        last_save: 0,
        next_folder: Some(1_100),
        next_reconcile: Some(1_300),
        next_expiry: None,
        missing_rearm: false,
        scan_in_progress: false,
        seed_pending: false,
        has_ending_answer: false,
        popup_watch: false,
    };
    assert_eq!(next_wake_millis(&input), 100_000);
}

/// Unsaved state wakes for the throttled save interval.
#[test]
fn dirty_state_wakes_for_save() {
    let input = WakeInput {
        now: 1_000,
        dirty: true,
        last_save: 997,
        next_folder: None,
        next_reconcile: None,
        next_expiry: None,
        missing_rearm: false,
        scan_in_progress: false,
        seed_pending: false,
        has_ending_answer: false,
        popup_watch: false,
    };
    assert_eq!(next_wake_millis(&input), 2_000);
}

/// A previous deadline in the past wakes at once,
/// and nothing newer than max waits longer than max.
#[test]
fn past_deadline_is_immediate_and_idle_is_capped() {
    let past = WakeInput {
        now: 1_000,
        dirty: false,
        last_save: 0,
        next_folder: Some(900),
        next_reconcile: None,
        next_expiry: None,
        missing_rearm: false,
        scan_in_progress: false,
        seed_pending: false,
        has_ending_answer: false,
        popup_watch: false,
    };
    assert_eq!(next_wake_millis(&past), 0);
    let far = WakeInput {
        now: 1_000,
        dirty: false,
        last_save: 0,
        next_folder: None,
        next_reconcile: None,
        next_expiry: None,
        missing_rearm: false,
        scan_in_progress: false,
        seed_pending: false,
        has_ending_answer: false,
        popup_watch: false,
    };
    assert_eq!(next_wake_millis(&far), MAX_IDLE_WAIT_MILLIS as u64);
}

/// While an answer with an end is stored,
/// the loop never waits more than five seconds.
#[test]
fn ending_answer_caps_idle_wait_to_five_seconds() {
    let input = WakeInput {
        now: 1_000,
        dirty: false,
        last_save: 0,
        next_folder: Some(1_300),
        next_reconcile: Some(1_300),
        next_expiry: Some(1_300),
        missing_rearm: false,
        scan_in_progress: false,
        seed_pending: false,
        has_ending_answer: true,
        popup_watch: false,
    };
    let wait = next_wake_millis(&input);
    assert!(
        wait <= 5_000,
        "waited {wait} ms with an ending answer stored"
    );
    assert!(wait > 0);
}

/// A standing pop-up or permission launcher wakes the loop every second
/// so a lock,
/// sign-out or its limit is noticed at once.
#[test]
fn popup_watch_caps_idle_wait_to_one_second() {
    let input = WakeInput {
        now: 1_000,
        dirty: false,
        last_save: 0,
        next_folder: Some(1_300),
        next_reconcile: Some(1_300),
        next_expiry: None,
        missing_rearm: false,
        scan_in_progress: false,
        seed_pending: false,
        has_ending_answer: false,
        popup_watch: true,
    };
    assert!(next_wake_millis(&input) <= 1_000);
    assert!(next_wake_millis(&input) > 0);
}
