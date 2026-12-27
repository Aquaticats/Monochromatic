//! What:
//!  Times one `Open` call of the largest batch of songs a message carries
//!  against one of a quarter as many,
//!  by turns on a private bus of the test's own,
//!  and fails when the hand-over takes more than in proportion to the number of files.
//! Why:
//!  A second start waits while it hands its files to the first one;
//!  work done per file against the whole list would pass every correctness test and only slow
//!  down on a large selection.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // hand-over-speed.unit.test.ts
//! ```

/// Imports the owned path type.
/// What:
///     `PathBuf` is an owned file path,
///     the sibling of the borrowed `Path`.
/// Why:
///     Each hand-over carries a list of owned paths.
use std::path::PathBuf;
/// Imports the length of time and the clock that reads elapsed time.
/// What:
///     `Duration` is a length of time;
///     `Instant` is a point on a clock that only moves forward.
/// Why:
///     One turn answers how long one hand-over took.
use std::time::{
    Duration,
    Instant,
};

/// Imports the test's own private bus and its helpers.
/// What:
///     `start_bus` starts a `dbus-daemon` on an abstract socket;
///     `holding_of` expects a start that holds the name and hands its holder back;
///     `MANY_SONGS` is the number of songs the crate's largest single-message test carries.
/// Why:
///     These tests must never touch the session bus of the person running them.
use super::tests::{
    MANY_SONGS,
    holding_of,
    start_bus,
};
/// Imports the Linux hand-over and its result vocabulary.
/// What:
///     `hand_over_on` runs one hand-over against a bus address the test names;
///     `Started` says whether it handed over,
/// held the name or went on alone.
/// Why:
///     The test uses the same code path the player's second start uses.
use super::{
    Started,
    hand_over_on,
};
/// Imports the bound of one bus step.
/// What:
///     `STEP_BOUND` is the longest one connect,
/// name claim or `Open` call may take.
/// Why:
///     Every hand-over in this test is bounded as the player bounds it.
use crate::STEP_BOUND;
/// Imports the comparison of two programs by turns.
/// What:
///     `compare_two_programs` runs a subject and a control in the same run,
///     the control twice in each round,
///     and judges how many times the subject took the control.
/// Why:
///     A time alone says nothing on a computer that other work shares.
use monochromatic_speed_comparison_in_turns::comparing_two_programs::{
    Rounds,
    Side,
    TimeASide,
    compare_two_programs,
};
/// Imports what a subject is held to and which turn stands for an arm.
/// What:
///     `Bounds` holds the figure compared,
///     the bound and how far the control may differ from itself;
///     `Figure` chooses the fastest or the middle turn.
/// Why:
///     Each limit is set from what was measured on the rented machine.
use monochromatic_speed_comparison_in_turns::judging_the_turns::{
    Bounds,
    Figure,
};

/// The application id the holder takes on the private bus.
/// It collides with nothing else there.
const APP: &str = "dev.monochromatic.opened-files-speed-growth";

/// The smaller batch:
/// a quarter of the songs one message carries.
/// Four times this many files is what the larger batch carries,
/// so one linear pass should take about four times as long.
const QUARTER_OF_MANY_SONGS: usize = MANY_SONGS / 4;

/// Most times the full batch may take the quarter batch.
///
/// Measured on a rented Google Cloud machine (4 processors) over ten green runs of the speed
/// tests:
/// the ratio ranged 3.98 to 4.21,
/// and one and a half times the highest is 6.31,
/// rounded up to 6.5.
const MOST_TIMES_QUARTER_SIZE: f64 = 6.5;

/// How far the two control arms may differ before the run says nothing.
///
/// Measured on the same ten runs:
/// the control against itself ranged 1.002 to 1.090;
/// 1.5 leaves room above the highest.
const MOST_CONTROL_SPREAD: f64 = 1.5;

/// Rounds before the first verdict.
/// One hand-over is a few milliseconds,
/// so three rounds cost little.
const ROUNDS_AT_LEAST: usize = 3;

/// Rounds before a failing verdict.
/// A comparison over its bound takes more rounds,
/// so one busy moment costs time,
/// not a false failure.
const ROUNDS_AT_MOST: usize = 5;

/// Builds `count` song paths in the shape the largest single-message test uses.
fn many_songs(count: usize) -> Vec<PathBuf> {
    // `0..count` counts from zero up to but not including `count`,
    // and `{number:06}` pads each number with zeros to six digits.
    return (0..count)
        .map(|number| return PathBuf::from(format!("/music/{number:06}.flac")))
        .collect();
}

/// Two hand-overs of different batch sizes on one private bus,
/// taking turns.
struct TwoHandOverSizes {
    /// The bus address both hand-overs use.
    address: String,
    /// The files the subject side carries.
    subject: Vec<PathBuf>,
    /// The files the control side carries.
    control: Vec<PathBuf>,
}

/// One hand-over turn on each side.
impl TimeASide for TwoHandOverSizes {
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        // `match` picks the subject's or the control's list; `.as_slice()` lends it.
        let files: &[PathBuf] = match side {
            Side::Subject => self.subject.as_slice(),
            Side::Control => self.control.as_slice(),
        };
        // `Instant::now()` reads the clock before the call and `.elapsed()` after it.
        let started_at: Instant = Instant::now();
        let started = hand_over_on(self.address.as_str(), APP, files, STEP_BOUND);
        let elapsed: Duration = started_at.elapsed();
        // A refused or lost hand-over would look quick and prove nothing.
        assert!(
            matches!(started, Started::HandedOver),
            "the hand-over of {} files did not finish",
            files.len()
        );
        return elapsed;
    }
}

/// Times one `Open` call of `MANY_SONGS` songs against one of a quarter as many,
/// by turns in the same run.
#[test]
fn hand_over_time_grows_at_most_in_proportion_to_the_number_of_files() {
    // The private bus and a holder of the application name on it.
    let bus = start_bus();
    let holder = holding_of(hand_over_on(bus.address.as_str(), APP, &[], STEP_BOUND));
    // The two batches; the full one is copied for the comparison value's owned field.
    let files_quarter: Vec<PathBuf> = many_songs(QUARTER_OF_MANY_SONGS);
    let files_many: Vec<PathBuf> = many_songs(MANY_SONGS);
    let mut programs: TwoHandOverSizes = TwoHandOverSizes {
        address: bus.address.clone(),
        subject: files_many,
        control: files_quarter,
    };
    // `.expect_within` prints every number and stops the test on a verdict over the bound or
    // one that says nothing.
    compare_two_programs(
        &mut programs,
        Rounds {
            warm_up: 0,
            at_least: ROUNDS_AT_LEAST,
            at_most: ROUNDS_AT_MOST,
        },
        Bounds {
            figure: Figure::NearFastest,
            most_times: MOST_TIMES_QUARTER_SIZE,
            most_control_spread: MOST_CONTROL_SPREAD,
        },
    )
    .expect_within("speed: a full message of songs against a quarter of one");
    // The holder is dropped last so the bus and its connection outlive every turn.
    drop(holder);
}
