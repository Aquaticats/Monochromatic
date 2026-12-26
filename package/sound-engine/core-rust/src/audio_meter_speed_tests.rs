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
///     `usize` is the whole number type sized for counting,
///     the sibling of `u32` and `u64`;
///     a change count indexes a list,
///     which takes `usize`.
/// Why:
///     The helper doubles a first size until the quickest run takes at least 250 microseconds;
///     one thousand changes is already near that time in an unoptimised build
///     and keeps the timed list small enough for the processor's nearer memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_CHANGE_COUNT = 1000;
/// ```
const FIRST_CHANGE_COUNT: usize = 1_000;

/// What:
///     `fn changes(count: usize) -> Vec<MeterSnapshot>` builds a list of `count` meter snapshots.
///     `Vec<MeterSnapshot>` is the owned,
///     growable list of snapshots;
///     its sibling `&[MeterSnapshot]` is a borrowed view,
///     which cannot be handed to the timed closure that mutates the list.
/// Why:
///     The timed reporter reads this list one snapshot after another,
///     and each snapshot differs from the one before so the reporter does its normal work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changes(count: number): MeterSnapshot[] {
///   return Array.from({ length: count }, (_, index) => ({
///     shortCallbacks: index,
///     silentFrames: index * 2,
///     lastRequestedFrames: index,
///     lastBufferFrames: index,
///   }));
/// }
/// ```
fn changes(count: usize) -> Vec<MeterSnapshot> {
    // What:     `(0..count)` is a range of whole numbers from zero up to but not including `count`.
    //           `.map(|index| ...)` turns each number into one snapshot with a closure.
    //           `.collect()` gathers the results into the `Vec<MeterSnapshot>` the return type names.
    // Why:      One snapshot per change gives the timed loop its input of the asked size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Array.from({ length: count }, (_, index) => ({ ... }));
    // ```
    return (0..count)
        .map(|index: usize| {
            // What:     `index as u64` widens the counter to the 64-bit type the snapshot fields
            //           use; `snapshot_fields` is the same number in every counter field so each
            //           field stands in the same relation to the change's index.
            // Why:      The snapshot's fields are `u64`, and the index is a `usize`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const counters = index;
            // ```
            let counters: u64 = index as u64;
            // What:     `MeterSnapshot { ... }` is a struct literal with all four counter fields.
            //           No trailing semicolon means the closure's tail expression returns it.
            // Why:      The reporter reads all four fields from one snapshot.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { shortCallbacks: counters, silentFrames: counters * 2,
            //          lastRequestedFrames: counters, lastBufferFrames: counters };
            // ```
            return MeterSnapshot {
                short_callbacks: counters,
                // `* 2` keeps the silent-frame count in a fixed relation to the underrun count.
                silent_frames: counters * 2,
                last_requested_frames: counters,
                last_buffer_frames: counters,
            };
        })
        .collect();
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
    //   (count) => changes(count), (list) => { ... });
    // ```
    assert_time_grows_linearly(
        "a series of meter changes read once each",
        FIRST_CHANGE_COUNT,
        // `|count: usize| return changes(count)` is the input builder; the helper calls it before
        // timing and gives the result to the timed closure below.
        |count: usize| return changes(count),
        // What:     `|series: &mut Vec<MeterSnapshot>| { ... }` is the timed closure;
        //           `&mut` lends the list so the loop can walk it with owned references.
        // Why:      The reporter is timed over every change in the list the helper built.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // (series) => { for (const [index, snapshot] of series.entries()) { ... } }
        // ```
        |series: &mut Vec<MeterSnapshot>| {
            // What:     `series.iter_mut().enumerate()` walks the list and pairs each snapshot with
            //           its index; `.iter_mut()` lends each element as `&mut MeterSnapshot`.
            // Why:      The index supplies the snapshot's time, and the snapshot is what the reporter
            //           reads.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const [index, snapshot] of series.entries()) { ... }
            // ```
            for (index, snapshot) in series.iter_mut().enumerate() {
                // What:     `start + Duration::from_secs(index as u64)` makes the time of this
                //           change: the fixed start plus its index in seconds.
                //           `as u64` widens the index, and `from_secs` builds the span.
                // Why:      Each later change gets a later time than the one before,
                //           as a real engine's changes do.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const now = start + index * 1000;
                // ```
                let now: Instant = start + Duration::from_secs(index as u64);
                // What:     `reporter.record(now, *snapshot)` reads one snapshot and returns the
                //           change worth logging, or `None` when nothing moved.
                //           `*snapshot` copies the snapshot out of the borrowed list element.
                // Why:      This is the work the engine does once per report;
                //           `black_box` below keeps the compiler from dropping the result.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const reported = reporter.record(now, snapshot);
                // ```
                let reported: Option<MeterSnapshot> = reporter.record(now, *snapshot);
                // What:     `black_box(reported);` hands the answer to the optimiser as a value
                //           somebody reads.
                // Why:      A result nobody uses could be removed, and the timed loop would do
                //           almost nothing.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // blackBox(reported);
                // ```
                black_box(reported);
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
