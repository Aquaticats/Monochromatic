//! Controls of the time a clone was made and of whether change times can be compared with it.

use super::{
    When,
    read_when_now,
    why_change_times_cannot_say,
};

/// A reading of one boot,
/// `realtime` nanoseconds on the wall clock `since_boot` nanoseconds after it.
fn when(
    boot: &str,
    realtime: i128,
    since_boot: i128,
) -> When {
    return When {
        boot: String::from(boot),
        realtime,
        since_boot,
    };
}

/// One second in nanoseconds.
const SECOND: i128 = 1_000_000_000;

#[test]
fn a_clock_that_ran_on_or_was_set_forward_keeps_the_change_times_comparable() {
    let made: When = when("a", 100 * SECOND, 10 * SECOND);
    for now in [
        when("a", 130 * SECOND, 40 * SECOND),
        when("a", 3_000 * SECOND, 40 * SECOND),
        // The clock's ordinary correction.
        when("a", 130 * SECOND - 1_000_000, 40 * SECOND),
    ] {
        assert_eq!(why_change_times_cannot_say(&made, &now), None, "{now:?}");
    }
}

#[test]
fn a_clock_set_back_or_a_restart_ends_the_comparison_of_change_times() {
    let made: When = when("a", 100 * SECOND, 10 * SECOND);
    let back: When = when("a", 129 * SECOND, 40 * SECOND);
    assert_eq!(
        why_change_times_cannot_say(&made, &back),
        Some("the computer's clock was set back since the copy was made")
    );
    let restarted: When = when("b", 200 * SECOND, 40 * SECOND);
    assert_eq!(
        why_change_times_cannot_say(&made, &restarted),
        Some("the computer was restarted since the copy was made")
    );
}

#[test]
fn this_machine_answers_its_clocks_and_boot() {
    let first: When = read_when_now().expect("the clocks and the boot answer");
    let second: When = read_when_now().expect("the clocks and the boot answer");
    assert_eq!(why_change_times_cannot_say(&first, &second), None);
    assert!(second.since_boot >= first.since_boot);
}
