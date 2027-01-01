//! What:
//!  Reading one report over a series of meter changes is timed at one number of changes
//!  and at four times that number,
//!  and the test fails when the time grows much faster than the number of changes.
//! Why:
//!  The engine reads the output's meter once per report while it feeds sound,
//!  so reading one change must cost the same however many changes came before it.
//!  A reporter that kept every earlier snapshot and looked at all of them would pass every
//!  correctness test and only slow down the engine over a long run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // audio-meter-speed.unit.test.ts
//! ```

/// Import the reporter and the snapshot it reads.
/// What:
///     `MeterReporter` turns one snapshot into the change worth logging,
///     and `MeterSnapshot` is the plain record of the output's counters.
///     `super::` names the parent file,
///     `audio_meter.rs`,
///     which declares both.
/// Why:
///     The timed work calls the reporter on a series of snapshots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MeterReporter, MeterSnapshot } from "./audio_meter";
/// ```
use super::{
    MeterReporter,
    MeterSnapshot,
};
/// Import the shared growth measurement.
/// What:
///     `assert_time_grows_linearly` times a function at two input sizes in turns on the thread's
///     processor clock and fails when the larger input took more than eight times the smaller
///     for four times the input.
/// Why:
///     It is the repository's helper for a function over large input;
///     `package/time-growth-with-input-size/core-rust/README.md` records its measured spread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { expectLinearTimeGrowth } from '@monochromatic-dev/test-harness-core-expect';
/// ```
use monochromatic_time_growth_with_input_size::assert_time_grows_linearly;
/// Import the hiding of a value from the optimiser.
/// What:
///     `black_box(value)` returns its argument while telling the compiler to assume the value is observed,
/// so the timed work is not removed as unused.
/// Why:
///     A reported change nobody reads could be skipped and look infinitely fast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use std::hint::black_box;
/// Import the span and point of time the reporter is handed.
/// What:
///     `Duration` is a length of time,
///     and `Instant` is a point on a clock that never goes back.
///     Their siblings `SystemTime` (wall-clock time) and plain `u64` milliseconds are not used
///     because the reporter's interface takes `Instant` and `Duration`.
/// Why:
///     The reporter asks for an `Instant` at each report,
///     and a fixed starting point plus the change's index gives one without waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now() returns a number, and a number stands for both.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///     How many changes one series starts with.
///     `u64` is the whole number type of the meter's own counters,
///     so a change's number needs no conversion;
///     its siblings `usize` and `u32` are for list positions and smaller counts.
/// Why:
///     A run shorter than 250 microseconds is not trusted by the helper,
///     which doubles the first size only a few times.
///     A release build on a GitHub runner read sixty-four thousand changes in less than that
///     (push-checks run 51872324308),
///     so the series starts above it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_CHANGE_COUNT = 200_000;
/// ```
const FIRST_CHANGE_COUNT: u64 = 200_000;

/// What:
///     `fn snapshot_after(changes: u64) -> MeterSnapshot` is what the meter shows after that many changes.
/// Why:
///     Each snapshot differs from the one before,
///     so the reporter does its normal work.
///     It is made where it is read:
///     a list of all snapshots would outgrow the processor's nearer memory at the larger size,
///     and the test would time the memory instead of the reporter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function snapshotAfter(changes: number): MeterSnapshot {
///   return { shortCallbacks: changes, silentFrames: changes * 2, lastRequestedFrames: changes, lastBufferFrames: changes };
/// }
/// ```
fn snapshot_after(changes: u64) -> MeterSnapshot {
    return MeterSnapshot {
        short_callbacks: changes,
        // `* 2` keeps the silent-frame count in a fixed relation to the underrun count.
        silent_frames: changes * 2,
        last_requested_frames: changes,
        last_buffer_frames: changes,
    };
}

/// What:
///     `fn main_measurement()` runs the growth assertion over `changes`.
/// Why:
///     It keeps the assertion in one named place the test calls,
///     so the test body says only what shape is measured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mainMeasurement(): void { ... }
/// ```
fn main_measurement() {
    // What:     `let mut reporter = MeterReporter::new();` makes one reporter that has reported
    //           nothing yet; `mut` lets the timed closure change it between snapshots.
    // Why:      Every call to the reporter in the timed loop uses the same reporter,
    //           which is how the engine uses one reporter over its lifetime.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reporter = new MeterReporter();
    // ```
    let mut reporter: MeterReporter = MeterReporter::new();
    // What:     `let start = Instant::now();` records one point in time.
    // Why:      The reporter asks for an `Instant` per snapshot;
    //           adding the snapshot's index to this point gives increasing times with no wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = Date.now();
    // ```
    let start: Instant = Instant::now();
    // What:     `assert_time_grows_linearly(...)` takes a name for the input shape,
    //           the first size,
    //           the input builder and the timed closure.
    // Why:      The test fails only when every series grew faster than eight times for four times
    //           the changes, the repository's bound for linear work.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assertTimeGrowsLinearly("a series of meter changes read once each", FIRST_CHANGE_COUNT,
    //   (count) => count, (count) => { ... });
    // ```
    assert_time_grows_linearly(
        "a series of meter changes read once each",
        FIRST_CHANGE_COUNT as usize,
        // The input is the number itself; `as u64` makes it the meter's counter type.
        |count: usize| return count as u64,
        // What:     `|count: &mut u64| { ... }` is the timed closure; `*count` reads the number behind the borrow.
        // Why:      The reporter is timed over that many changes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // (count) => { for (let change = 0; change < count; change += 1) { ... } }
        // ```
        |count: &mut u64| {
            for change in 0..*count {
                // Each later change gets a later time than the one before, as a real engine's changes do.
                let now: Instant = start + Duration::from_secs(change);
                // What:     `black_box(...)` around the snapshot and around the answer hides both from the optimiser.
                // Why:      The compiler could otherwise foresee every snapshot, or drop an answer nobody reads,
                //           and the loop would do almost nothing.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // blackBox(reporter.record(now, blackBox(snapshotAfter(change))));
                // ```
                black_box(reporter.record(now, black_box(snapshot_after(change))));
            }
        },
    );
}

/// What:
///     `#[test] fn reading_each_meter_change_costs_the_same_regardless_of_earlier_changes()`
///     runs the growth measurement.
/// Why:
///     The test runner discovers and runs this function,
///     and a reporter whose cost grew with the series fails it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test("reading each meter change costs the same regardless of earlier changes", () => {
///   mainMeasurement();
/// });
/// ```
#[test]
fn reading_each_meter_change_costs_the_same_regardless_of_earlier_changes() {
    // Runs the measurement the helper above holds.
    main_measurement();
}
