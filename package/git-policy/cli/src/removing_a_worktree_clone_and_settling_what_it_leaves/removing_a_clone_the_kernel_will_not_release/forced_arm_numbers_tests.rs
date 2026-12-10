//! Controls for the waits the forced arm runs with:
//!  every constant has a value and a window arms from them,
//!  the reader reads the shipped window as a dead handler and one period
//!  sooner as a live one,
//!  a control's own window counts whole periods,
//!  the shipped window ends inside one sweep of 256 clones and covers one of
//!  128,
//!  and the refusal a build with an unset constant answers names that
//!  constant.
//! Why:
//!  Each value is a picked number,
//!  so each control derives its own figures from the constants and from the
//!  record those constants cite,
//!  and none of them repeats a value as a literal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! assert(window.giveUp() > SWEEP_OF_64_CLONES); assert(window.giveUp() / ONE_CLONE < 256);
//! ```

use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_arm_numbers::*;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::removal_progress_file::ProgressFile;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;
use std::time::Duration;

/// The sweep of 64 clones step 22 measured at 853 milliseconds,
/// which its four-period window was offered as 4.7 times
/// (`doc/planning/cli-git-zfs-step-22-guest-half-measurements.md`,
/// "The values this measurement would support").
const A_SWEEP_OF_64_CLONES: Duration = Duration::from_millis(853);

/// The cost of one clone past the base that step 22's second round measured,
/// 19.5 milliseconds between its 256-clone and its 512-clone sweep
/// (same record,
/// "The sweep's cost past 64 clones"),
/// which is what turns the window into a number of clones.
const THE_COST_OF_ONE_CLONE_PAST_THE_BASE: Duration = Duration::from_micros(19_500);

/// The clones of one sweep the second round measured below the window's end
/// (same record,
/// same section).
const THE_CLONES_OF_THE_128_CLONE_SWEEP: u64 = 128;

/// The clones of one sweep the second round measured above the window's end
/// (same record,
/// same section),
/// which is the arm the design says the window contradicts.
const THE_CLONES_OF_THE_256_CLONE_SWEEP: u64 = 256;

/// One progress file at a fixture folder of this control's own,
/// whose heartbeat is the one asked for,
/// which is the shape the live handler has beside the receipt.
fn a_file_with(
    name: &str,
    heartbeat: Duration,
) -> ProgressFile {
    let folder: PathBuf = fixture(name);
    let owner: u32 = std::fs::metadata(folder.as_path())
        .expect("the fixture folder's own facts")
        .uid();
    let dataset: DatasetGuid =
        DatasetGuid::parse("18446744073709551615").expect("a canonical GUID");
    let nonce: RequestNonce =
        RequestNonce::parse("00112233445566778899aabbccddeeff").expect("a canonical nonce");
    return ProgressFile::at(folder, owner, dataset, nonce, heartbeat);
}

/// Every wait has a value,
/// the window arms from them,
/// and no value is zero.
#[test]
fn every_wait_has_a_value_and_a_window_arms_from_them() {
    let window: TimeoutWindow =
        TimeoutWindow::of_the_constants().expect("every constant has a value");
    assert_eq!(Some(window.termination()), TERMINATION_WAIT);
    assert_eq!(Some(window.heartbeat()), HEARTBEAT_PERIOD);
    assert_eq!(the_stop_wait().ok(), STOP_WAIT);
    // A value of zero would make the wait no wait and the window one instant,
    // which every reader below would still call a window.
    assert!(window.termination() > Duration::ZERO);
    assert!(window.heartbeat() > Duration::ZERO);
    assert!(STOP_WAIT.expect("a value") > Duration::ZERO);
}

/// What:
///  The destroy's re-ask has a bound,
///  the pause between two asks is shorter than it,
///  and a build that unsets the bound refuses with the constant's own name.
/// Why:
///  A bound that a build answered with nothing would make the removal ask once and read that answer as final,
///  and a pause as long as the bound would spend the whole of it before the second ask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theReleaseWait()).toBe(RELEASE_WAIT); expect(RELEASE_ASK_PAUSE < RELEASE_WAIT!).toBe(true);
/// ```
#[test]
fn the_destroys_re_ask_has_a_bound_and_a_pause_shorter_than_it() {
    let bound: Duration = the_release_wait().expect("the release sets its own bound");
    assert_eq!(Some(bound), RELEASE_WAIT);
    assert!(bound > Duration::ZERO, "a bound of zero would ask once");
    assert!(
        RELEASE_ASK_PAUSE > Duration::ZERO,
        "a pause of zero would ask without letting the kernel's deferred work run at all"
    );
    assert!(
        RELEASE_ASK_PAUSE < bound,
        "the pause is shorter than the bound, so one pause can never spend the whole of it"
    );
    // The bound holds more than one pause, which is what makes a second ask possible at all.
    let pauses_the_bound_holds: u32 =
        u32::try_from(bound.as_nanos() / RELEASE_ASK_PAUSE.as_nanos()).expect("a small count");
    assert!(
        pauses_the_bound_holds > 1,
        "the bound holds {pauses_the_bound_holds} pause, which asks the pool once"
    );
    assert_eq!(RefusedClock::ReleaseWait.constant(), "T_release");
    let refusal: String = RefusedClock::ReleaseWait.to_string();
    assert!(refusal.contains("T_release"), "{refusal}");
}

/// The reader answers "gone" at exactly the shipped window,
/// and "alive" one whole period sooner.
#[test]
fn the_reader_reads_the_shipped_window_as_death_and_one_period_sooner_as_life() {
    let window: TimeoutWindow =
        TimeoutWindow::of_the_constants().expect("every constant has a value");
    let file: ProgressFile = a_file_with("forced_arm_numbers_reader", window.heartbeat());
    let give_up: Duration = window.give_up();
    assert!(
        !file.gives_up(give_up - window.heartbeat()),
        "a counter that has not moved for one period fewer than the window is a live handler"
    );
    assert!(
        !file.gives_up(give_up - Duration::from_nanos(1)),
        "one nanosecond before the window the handler is still alive"
    );
    assert!(
        file.gives_up(give_up),
        "a counter that has not moved for the whole window is a dead handler"
    );
}

/// A control's own window is whole periods of whatever period it is given,
/// which is the relation the design fixes and no shipped duration.
#[test]
fn a_controls_window_counts_whole_periods() {
    let period: Duration = Duration::from_millis(7);
    let window: TimeoutWindow = TimeoutWindow::at(Duration::from_millis(120), period);
    assert_eq!(window.termination(), Duration::from_millis(120));
    assert_eq!(window.heartbeat(), period);
    assert_eq!(window.give_up(), period * GIVE_UP_HEARTBEATS);
    // The window is longer than one period, which a multiple of one would not be,
    // and the comparison is the window's own rather than the constant's.
    assert!(
        window.give_up() > period,
        "a window of one period would read a single late publish as death"
    );
}

/// The shipped window covers a parent of 128 clones and ends inside one sweep
/// of 256,
/// which is the size the design says it contradicts.
#[test]
fn the_shipped_window_ends_inside_one_sweep_of_256_clones() {
    let window: TimeoutWindow =
        TimeoutWindow::of_the_constants().expect("every constant has a value");
    let give_up: Duration = window.give_up();
    assert!(
        give_up > A_SWEEP_OF_64_CLONES,
        "the sweep the first round measured fits inside the window: {give_up:?}"
    );
    let clones_the_window_covers: u64 =
        u64::try_from(give_up.as_micros() / THE_COST_OF_ONE_CLONE_PAST_THE_BASE.as_micros())
            .expect("a window of seconds is a count of clones");
    assert!(
        clones_the_window_covers >= THE_CLONES_OF_THE_128_CLONE_SWEEP,
        "the window covers a parent of 128 clones and it covered {clones_the_window_covers}"
    );
    assert!(
        clones_the_window_covers < THE_CLONES_OF_THE_256_CLONE_SWEEP,
        "the window ends before a 256-clone sweep finishes and it covered {clones_the_window_covers} clones"
    );
}

/// A build that unsets a constant refuses,
/// and the refusal names the constant it holds.
#[test]
fn a_refusal_names_the_constant_a_build_has_unset() {
    let refusal: RefusedClock = RefusedClock::TerminationWait;
    let sentence: String = refusal.to_string();
    assert!(sentence.contains(refusal.constant()), "{sentence}");
    assert_eq!(RefusedClock::TerminationWait.constant(), "T_wait");
    assert_eq!(RefusedClock::Heartbeat.constant(), "T_h");
    assert_eq!(RefusedClock::StopWait.constant(), "T_stop");
}
