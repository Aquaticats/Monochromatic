//! Controls for converting a system time into Unix seconds.

/// Everything in the file under test,
/// its private names included.
use super::*;

/// What:
///     `std::time::Duration` names a span of time the test adds to the Unix epoch.
/// Why:
///     A fixed span makes the expected number exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // number of milliseconds added to `new Date(0)`.
/// ```
use std::time::Duration;

/// The Unix epoch is zero seconds and one second later is one.
#[test]
fn unix_epoch_is_zero_and_one_second_is_one() {
    assert_eq!(
        unix_seconds_from_system_time(UNIX_EPOCH).expect("the epoch is a valid time"),
        0
    );
    let later: SystemTime = UNIX_EPOCH + Duration::from_secs(1);
    assert_eq!(
        unix_seconds_from_system_time(later).expect("one second after the epoch is valid"),
        1
    );
}

/// A time before 1970 is an error that keeps the standard library's message.
#[test]
fn time_before_epoch_is_refused_with_system_message() {
    let early: SystemTime = UNIX_EPOCH - Duration::from_secs(1);
    let expected: String = early
        .duration_since(UNIX_EPOCH)
        .expect_err("one second before the epoch is before it")
        .to_string();
    let error: AccessError =
        unix_seconds_from_system_time(early).expect_err("before 1970 is refused");
    assert_eq!(error.message(), expected);
}

/// The current clock lies between the times read just before and just after it.
#[test]
fn now_lies_between_the_times_read_around_it() {
    let before: i64 = unix_seconds_from_system_time(SystemTime::now()).expect("before is valid");
    let found: i64 = now_unix_seconds().expect("now is valid");
    let after: i64 = unix_seconds_from_system_time(SystemTime::now()).expect("after is valid");
    assert!(before <= found);
    assert!(found <= after);
}
