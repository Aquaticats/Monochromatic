//! What:
//! Tests of the start and end protocol:
//! the state files,
//! the lock that keeps one service,
//! and a call stopped or a service stopped at each step.
//! Why:
//! A call in the moment of the service's end must find the service or start a new one;
//! stopping either side at every step shows the order holds.

/// Import the file operations that backdate a marker or a last use.
use std::fs;
/// Import the modification-time type of a fixture file.
use std::time::SystemTime;
/// Import the spanned durations of the idle bar and of an old timestamp.
use std::time::Duration;

/// Import the disposable folder of one test.
use crate::lean::test_support::scratch;
/// Import the end bar of the service.
use crate::lean::age_bars::IDLE_END_SECONDS;
/// Import the protocol under test.
use super::service_state::{
    ClaimOutcome,
    EndOutcome,
    LAST_USE_FILE_NAME,
    STARTING_TRUST_SECONDS,
    clear_the_start_marker_of_a_service,
    last_use_age,
    note_a_use_and_claim_the_start,
    starting_is_recent,
    step,
    try_to_end_the_service,
    try_to_hold_the_service_lifetime,
    touch_last_use,
};

/// A folder holding one test's state files.
fn state_folder() -> tempfile::TempDir {
    return scratch();
}

/// Answers now as `seconds` after the epoch.
fn moment(seconds: u64) -> SystemTime {
    return SystemTime::UNIX_EPOCH + Duration::from_secs(seconds);
}

/// Makes the last use `age` seconds old.
fn backdate_last_use(
    state: &std::path::Path,
    age: u64,
    now: SystemTime,
) {
    touch_last_use(state, now - Duration::from_secs(age)).expect("last use");
    let file = fs::File::options()
        .write(true)
        .open(state.join(LAST_USE_FILE_NAME))
        .expect("last-use file");
    file.set_times(fs::FileTimes::new().set_modified(now - Duration::from_secs(age)))
        .expect("backdated last use");
}

#[test]
fn a_first_call_touches_the_last_use_and_claims_the_start() {
    let folder: tempfile::TempDir = state_folder();
    let state = folder.path();
    let now: SystemTime = moment(1_000_000);
    let claimed = note_a_use_and_claim_the_start(state, now, &mut |_| return false)
        .expect("claim");
    assert_eq!(claimed, ClaimOutcome::Start);
    assert_eq!(last_use_age(state, now), Some(Duration::ZERO));
    assert!(starting_is_recent(state, now));
}

#[test]
fn a_second_call_while_the_first_marker_is_fresh_starts_nothing() {
    let folder: tempfile::TempDir = state_folder();
    let state = folder.path();
    let now: SystemTime = moment(1_000_000);
    assert_eq!(
        note_a_use_and_claim_the_start(state, now, &mut |_| return false).expect("first"),
        ClaimOutcome::Start
    );
    assert_eq!(
        note_a_use_and_claim_the_start(
            state,
            now + Duration::from_secs(1),
            &mut |_| return false
        )
        .expect("second"),
        ClaimOutcome::Running
    );
}

#[test]
fn a_start_marker_older_than_its_trust_expires_and_a_call_starts_again() {
    let folder: tempfile::TempDir = state_folder();
    let state = folder.path();
    let now: SystemTime = moment(1_000_000);
    assert_eq!(
        note_a_use_and_claim_the_start(state, now, &mut |_| return false).expect("first"),
        ClaimOutcome::Start
    );
    let later: SystemTime = now + Duration::from_secs(STARTING_TRUST_SECONDS + 1);
    assert!(!starting_is_recent(state, later));
    assert_eq!(
        note_a_use_and_claim_the_start(state, later, &mut |_| return false).expect("later"),
        ClaimOutcome::Start
    );
}

#[test]
fn a_call_while_a_service_holds_the_lifetime_lock_starts_nothing() {
    let folder: tempfile::TempDir = state_folder();
    let state = folder.path();
    let now: SystemTime = moment(1_000_000);
    let alive = try_to_hold_the_service_lifetime(state)
        .expect("lock")
        .expect("free");
    assert_eq!(
        note_a_use_and_claim_the_start(state, now, &mut |_| return false).expect("call"),
        ClaimOutcome::Running
    );
    drop(alive);
    assert_eq!(
        note_a_use_and_claim_the_start(state, now + Duration::from_secs(20), &mut |_| {
            return false
        })
        .expect("after end"),
        ClaimOutcome::Start
    );
}

#[test]
fn a_service_ends_only_when_the_last_use_is_three_hours_old() {
    let folder: tempfile::TempDir = state_folder();
    let state = folder.path();
    let now: SystemTime = moment(1_000_000);
    let alive = try_to_hold_the_service_lifetime(state)
        .expect("lock")
        .expect("free");
    backdate_last_use(state, IDLE_END_SECONDS - 1, now);
    let (still, kept) = try_to_end_the_service(
        state,
        now,
        Duration::from_secs(IDLE_END_SECONDS),
        Some(alive),
        &mut |_| return false,
    )
    .expect("check");
    assert_eq!(still, EndOutcome::Alive);
    assert!(kept.is_some());
    backdate_last_use(state, IDLE_END_SECONDS, now);
    let (ended, gone) = try_to_end_the_service(
        state,
        now,
        Duration::from_secs(IDLE_END_SECONDS),
        kept,
        &mut |_| return false,
    )
    .expect("check");
    assert_eq!(ended, EndOutcome::End);
    assert!(gone.is_none());
    assert_eq!(
        note_a_use_and_claim_the_start(state, now, &mut |_| return false).expect("call"),
        ClaimOutcome::Start
    );
}

#[test]
fn a_call_stopped_after_any_step_keeps_the_service_alive() {
    for stopped_at in [step::CALL_TOUCHED_LAST_USE, step::CALL_HOLDS_CHANGE_LOCK] {
        let folder: tempfile::TempDir = state_folder();
        let state = folder.path();
        let now: SystemTime = moment(1_000_000);
        let alive = try_to_hold_the_service_lifetime(state)
            .expect("lock")
            .expect("free");
        backdate_last_use(state, IDLE_END_SECONDS, now);
        let mut hook = |at: u8| return at == stopped_at;
        let outcome = note_a_use_and_claim_the_start(state, now, &mut hook).expect("call");
        assert_eq!(outcome, ClaimOutcome::Stopped, "{stopped_at}");
        let (ended, _) = try_to_end_the_service(
            state,
            now,
            Duration::from_secs(IDLE_END_SECONDS),
            Some(alive),
            &mut |_| return false,
        )
        .expect("service end");
        assert_eq!(ended, EndOutcome::Alive, "step {stopped_at}");
    }
    for stopped_at in [
        step::CALL_FOUND_NO_SERVICE,
        step::CALL_FOUND_NO_START,
        step::CALL_MARKED_START,
        step::CALL_RELEASED_CHANGE_LOCK,
    ] {
        let folder: tempfile::TempDir = state_folder();
        let state = folder.path();
        let now: SystemTime = moment(1_000_000);
        let mut hook = |at: u8| return at == stopped_at;
        let outcome = note_a_use_and_claim_the_start(state, now, &mut hook).expect("call");
        assert_eq!(outcome, ClaimOutcome::Stopped, "{stopped_at}");
        let later: SystemTime = now + Duration::from_secs(STARTING_TRUST_SECONDS + 1);
        assert_eq!(
            note_a_use_and_claim_the_start(state, later, &mut |_| return false).expect("later"),
            ClaimOutcome::Start,
            "step {stopped_at}"
        );
    }
}

#[test]
fn a_service_stopped_at_any_end_step_leaves_a_call_free_to_start_a_new_one() {
    for stopped_at in [
        step::SERVICE_HOLDS_END_LOCK,
        step::SERVICE_FOUND_IDLE,
        step::SERVICE_RELEASED_LIFETIME,
        step::SERVICE_CLEARED_STATE,
    ] {
        let folder: tempfile::TempDir = state_folder();
        let state = folder.path();
        let now: SystemTime = moment(1_000_000);
        let alive = try_to_hold_the_service_lifetime(state)
            .expect("lock")
            .expect("free");
        backdate_last_use(state, IDLE_END_SECONDS, now);
        let mut hook = |at: u8| return at == stopped_at;
        let (outcome, kept) = try_to_end_the_service(
            state,
            now,
            Duration::from_secs(IDLE_END_SECONDS),
            Some(alive),
            &mut hook,
        )
        .expect("service end");
        assert_eq!(outcome, EndOutcome::Stopped, "step {stopped_at}");
        drop(kept);
        assert_eq!(
            note_a_use_and_claim_the_start(state, now, &mut |_| return false).expect("call"),
            ClaimOutcome::Start,
            "step {stopped_at}"
        );
    }
}

#[test]
fn a_call_after_the_service_end_finds_the_lifetime_lock_free_before_any_marker_is_cleared() {
    let folder: tempfile::TempDir = state_folder();
    let state = folder.path();
    let now: SystemTime = moment(1_000_000);
    let alive = try_to_hold_the_service_lifetime(state)
        .expect("lock")
        .expect("free");
    note_a_use_and_claim_the_start(state, now, &mut |_| return false).expect("marker");
    clear_the_start_marker_of_a_service(state).expect("clear");
    backdate_last_use(state, IDLE_END_SECONDS, now);
    let (ended, _) = try_to_end_the_service(
        state,
        now,
        Duration::from_secs(IDLE_END_SECONDS),
        Some(alive),
        &mut |_| return false,
    )
    .expect("end");
    assert_eq!(ended, EndOutcome::End);
    let claimed = note_a_use_and_claim_the_start(state, now, &mut |_| return false).expect("call");
    assert_eq!(claimed, ClaimOutcome::Start);
}
