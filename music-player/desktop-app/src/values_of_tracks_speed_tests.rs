//! Speed test of the two track-value maps beside a `HashMap` keyed by whole paths.
//!
//! What:
//!     `a_hundred_thousand_tracks_are_looked_up_as_fast_as_in_a_whole_path_map`
//!     times each lookup workload in turns against a `HashMap` of the same paths and fails when the compact map
//!     takes more than twice as long.
//! Why:
//!     the controller and the window keep one value per track and look it up for each row they show;
//!     the compact map took the place of a `HashMap` keyed by whole paths,
//!     so a lookup that became slower would reach every fold of the list.

/// Import the round settings of the turn-taking comparison.
/// What:
///     `Rounds` says how many warm-up and counted rounds the comparison takes;
///     `Side` says whether an arm is the subject or the control.
/// Why:
///     the subject and the control must take turns in one run on a machine other work shares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Rounds, Side } from '@monochromatic/speed-comparison-in-turns';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::{
    Rounds,
    Side,
    TimeASide,
    compare_two_programs,
};
/// Import the bounds and the figure a comparison reads.
/// What:
///     `Bounds` holds the figure and the limits,
///     and `Figure` says which turn stands for an arm.
/// Why:
///     the bound and the allowed control spread are the caller's choice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Bounds, Figure } from '@monochromatic/speed-comparison-in-turns';
/// ```
use monochromatic_speed_comparison_in_turns::judging_the_turns::{
    Bounds,
    Figure,
};
/// Import the standard map the compact map is compared with.
/// What:
///     `HashMap` is the standard library's hash table keyed by whole owned paths.
/// Why:
///     it is the older way the values were held,
/// and the control of the comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Map.
/// ```
use std::collections::HashMap;
/// Import the compiler hint that keeps a counted answer alive.
/// What:
///     `black_box` hides a value from the optimizer so the work producing it is not removed.
/// Why:
///     a lookup whose answer nobody reads would measure nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a value read into a variable.
/// ```
use std::hint::black_box;
/// Import the path types.
/// What:
///     `PathBuf` owns a path and `Path` lends one.
/// Why:
///     the test builds owned paths and lends them to lookups.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the time span and the clock.
/// What:
///     `Duration` is an elapsed span and `Instant` a point on a monotonic clock.
/// Why:
///     each turn times one lookup workload between two instants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now() and milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Import the parent test module's names,
/// helpers and value types.
/// What:
///     `use super::*` brings `track_path`,
/// `fact`,
/// `measure` and the imports of `values_of_tracks_tests.rs`.
/// Why:
///     the speed test uses the same invented library and values as the memory test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * from './values_of_tracks_tests';
/// ```
use super::*;

/// The tracks the maps hold.
/// What:
///     `TRACKS` is 100,000,
/// the larger library the values map promises to serve.
/// Why:
///     a hundred thousand songs is the size the list's lookup promise names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRACKS = 100_000;
/// ```
const TRACKS: usize = 100_000;
/// The rows one page shows.
/// What:
///     `PAGE_ROWS` is 100 track lookups in one page of the window.
/// Why:
///     a projection looks up the rows of one page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PAGE_ROWS = 100;
/// ```
const PAGE_ROWS: usize = 100;
/// The lookups of one batch.
/// What:
///     `BATCH_LEVELS` is 1,000 single-track lookups in one batch.
/// Why:
///     a level arriving looks one track up at a time,
/// many times in a row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BATCH_LEVELS = 1_000;
/// ```
const BATCH_LEVELS: usize = 1_000;
/// How often the page and batch lookups repeat in one turn.
/// What:
///     `REPEATS` is 20 passes over one page and one batch.
/// Why:
///     enough lookups for the clock to tell a turn from nothing while the suite stays quick.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REPEATS = 20;
/// ```
const REPEATS: usize = 20;
/// The warm-up rounds thrown away first.
/// What:
///     `WARM_UP_ROUNDS` is one discarded round.
/// Why:
///     the first turn fills caches that later turns read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WARM_UP_ROUNDS = 1;
/// ```
const WARM_UP_ROUNDS: usize = 1;
/// The counted rounds before the first verdict.
/// What:
///     `ROUNDS_AT_LEAST` is five counted rounds.
/// Why:
///     five turns of each arm give the middle turn a stable value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROUNDS_AT_LEAST = 5;
/// ```
const ROUNDS_AT_LEAST: usize = 5;
/// The counted rounds at most when a run was not within its bound.
/// What:
///     `ROUNDS_AT_MOST` is fifteen counted rounds.
/// Why:
///     one busy moment costs a round of five,
/// not a false failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROUNDS_AT_MOST = 15;
/// ```
const ROUNDS_AT_MOST: usize = 15;
/// The most times of the whole-path map a compact lookup may take.
/// What:
///     `MOST_TIMES_OF_HASH_MAP` is 2.0.
/// Why:
///     the compact map looks one path up in about the time of the whole-path map;
///     the doubled bound allows a shared machine's noise and still fails a lookup that scans the tracks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_TIMES_OF_HASH_MAP = 2.0;
/// ```
const MOST_TIMES_OF_HASH_MAP: f64 = 2.0;
/// How far the control's two arms may differ before a run says nothing.
/// What:
///     `MOST_CONTROL_SPREAD` is 2.0.
/// Why:
///     the same whole-path lookup run twice on a busy machine can differ,
/// so the run goes on up to the most rounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_CONTROL_SPREAD = 2.0;
/// ```
const MOST_CONTROL_SPREAD: f64 = 2.0;

/// The index of the track a step looks up.
/// What:
///     `spread` maps a step number to a track across the whole library.
/// Why:
///     the lookups must not read only neighbouring tracks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const spread = (step: number) => (step * 2_654_435_761) % count;
/// ```
fn spread(
    step: usize,
    count: usize,
) -> usize {
    return step.wrapping_mul(2_654_435_761) % count;
}

/// Times the page and single-track lookups of one map.
/// What:
///     `time_lookups` runs the fixed lookup workload through `look_up` and answers how long it took.
/// Why:
///     both maps must do exactly the same lookups for their times to compare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function timeLookups<V>(paths, lookUp): Duration { /* loops */ }
/// ```
fn time_lookups<V: Copy>(
    paths: &[PathBuf],
    look_up: impl Fn(&Path) -> Option<V>,
) -> Duration {
    // The count of tracks the steps spread over.
    let count: usize = paths.len();
    // A running count of answers, so no lookup is discarded by the optimizer.
    let mut answered: usize = 0;
    // Start the clock before the page lookups.
    let started: Instant = Instant::now();
    // Walk the pages and their rows, as a projection does.
    for page in 0..REPEATS {
        // Choose the first row of this page, clamped so the page fits.
        let first: usize = spread(page, count).min(count - PAGE_ROWS);
        // Look up each row of the page.
        for path in &paths[first..first + PAGE_ROWS] {
            // Count a found answer, keeping the lookup alive.
            answered += usize::from(black_box(look_up(path)).is_some());
        }
    }
    // Look up one track at a time, as arriving levels do.
    for step in 0..REPEATS * BATCH_LEVELS {
        // Keep the single-track answer alive too.
        answered += usize::from(black_box(look_up(&paths[spread(step, count)])).is_some());
    }
    // Read the clock after the workload.
    let elapsed: Duration = started.elapsed();
    // Every lookup must have found its invented track.
    assert_eq!(
        answered,
        REPEATS * (PAGE_ROWS + BATCH_LEVELS),
        "every invented track is found"
    );
    // Return the time the workload took.
    return elapsed;
}

/// The facts maps taking turns:
/// the compact map as the subject and the whole-path map as the control.
/// What:
///     `FactArms` holds both maps of the same 100,000 invented tracks.
/// Why:
///     `compare_two_programs` runs one arm at a time through the `TimeASide` interface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FactArms { paths; compact; wholePath; time(side): Duration }
/// ```
struct FactArms {
    /// The invented paths both maps hold.
    paths: Vec<PathBuf>,
    /// The compact map under test.
    compact: crate::sweep_report::KnownFacts,
    /// The whole-path map it replaced and is compared with.
    whole_path: HashMap<PathBuf, KnownFact>,
}

/// The turns of the facts comparison.
impl FactArms {
    /// Build both maps over the invented library.
    /// What:
    ///     `new` fills a compact map and a whole-path map with the same `TRACKS` facts.
    /// Why:
    ///     both arms must hold the same tracks and values before they take turns.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newFactArms(paths): FactArms { /* insert facts */ }
    /// ```
    fn new(paths: Vec<PathBuf>) -> FactArms {
        // Start the compact map empty.
        let mut compact: crate::sweep_report::KnownFacts = Default::default();
        // Start the whole-path map empty.
        let mut whole_path: HashMap<PathBuf, KnownFact> = HashMap::new();
        // Fill both maps in the same track order.
        for (index, path) in paths.iter().enumerate() {
            // Insert the invented fact into the compact map.
            compact.insert(path, fact(index));
            // Clone the path because the whole-path map owns its keys.
            whole_path.insert(path.clone(), fact(index));
        }
        // Return both arms and the paths they share.
        return FactArms {
            paths,
            compact,
            whole_path,
        };
    }
}

/// Taking a turn of the facts comparison.
impl TimeASide for FactArms {
    /// Time one arm of the facts comparison.
    /// What:
    ///     `time` times the compact map for `Side::Subject` and the whole-path map for `Side::Control`.
    /// Why:
    ///     the comparison alternates which arm goes first in each round.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// time(side) { return side === 'subject' ? lookUp(compact) : lookUp(wholePath); }
    /// ```
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        // Pick the arm the comparison asked for.
        return match side {
            // The compact map is the subject.
            Side::Subject => time_lookups(&self.paths, |path| return self.compact.get(path)),
            // The whole-path map is the control.
            Side::Control => time_lookups(&self.paths, |path| {
                return self.whole_path.get(path).copied();
            }),
        };
    }
}

/// The measures maps taking turns:
/// the compact map as the subject and the whole-path map as the control.
/// What:
///     `MeasureArms` holds both maps of the same 100,000 invented tracks.
/// Why:
///     the window looks up measures per row the same way the controller looks up facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class MeasureArms { paths; compact; wholePath; time(side): Duration }
/// ```
struct MeasureArms {
    /// The invented paths both maps hold.
    paths: Vec<PathBuf>,
    /// The compact map under test.
    compact: crate::track_measure::Measures,
    /// The whole-path map it replaced and is compared with.
    whole_path: HashMap<PathBuf, TrackMeasure>,
}

/// The turns of the measures comparison.
impl MeasureArms {
    /// Build both maps over the invented library.
    /// What:
    ///     `new` fills a compact map and a whole-path map with the same `TRACKS` measures.
    /// Why:
    ///     both arms must hold the same tracks and values before they take turns.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newMeasureArms(paths): MeasureArms { /* insert measures */ }
    /// ```
    fn new(paths: Vec<PathBuf>) -> MeasureArms {
        // Start the compact map empty.
        let mut compact: crate::track_measure::Measures = Default::default();
        // Start the whole-path map empty.
        let mut whole_path: HashMap<PathBuf, TrackMeasure> = HashMap::new();
        // Fill both maps in the same track order.
        for (index, path) in paths.iter().enumerate() {
            // Insert the invented measure into the compact map.
            compact.insert(path, measure(index));
            // Clone the path because the whole-path map owns its keys.
            whole_path.insert(path.clone(), measure(index));
        }
        // Return both arms and the paths they share.
        return MeasureArms {
            paths,
            compact,
            whole_path,
        };
    }
}

/// Taking a turn of the measures comparison.
impl TimeASide for MeasureArms {
    /// Time one arm of the measures comparison.
    /// What:
    ///     `time` times the compact map for `Side::Subject` and the whole-path map for `Side::Control`.
    /// Why:
    ///     the comparison alternates which arm goes first in each round.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// time(side) { return side === 'subject' ? lookUp(compact) : lookUp(wholePath); }
    /// ```
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        // Pick the arm the comparison asked for.
        return match side {
            // The compact map is the subject.
            Side::Subject => time_lookups(&self.paths, |path| return self.compact.get(path)),
            // The whole-path map is the control.
            Side::Control => time_lookups(&self.paths, |path| {
                return self.whole_path.get(path).copied();
            }),
        };
    }
}

/// Fails unless the compact map looks a path up within the bound of the whole-path map.
/// What:
///     `assert_lookups_within` runs a comparison and demands a within verdict.
/// Why:
///     one bound and one message are enough for both kinds of value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertLookupsWithin(name, arms) { /* compare and expectWithin */ }
/// ```
fn assert_lookups_within(
    what: &str,
    comparison: &mut impl TimeASide,
) {
    // Build the bound once from the shipped constants.
    let bounds: Bounds = Bounds {
        figure: Figure::Middle,
        most_times: MOST_TIMES_OF_HASH_MAP,
        most_control_spread: MOST_CONTROL_SPREAD,
    };
    // Run the turn-taking comparison and keep its verdict.
    let judged = compare_two_programs(
        comparison,
        Rounds {
            warm_up: WARM_UP_ROUNDS,
            at_least: ROUNDS_AT_LEAST,
            at_most: ROUNDS_AT_MOST,
        },
        bounds,
    );
    // Fail unless the compact map stayed within its bound.
    judged.expect_within(what);
}

/// The compact facts and measures maps are looked up as fast as whole-path `HashMap`s.
/// What:
///     `a_hundred_thousand_tracks_are_looked_up_as_fast_as_in_a_whole_path_map`
///     runs the two comparisons at 100,000 invented tracks.
/// Why:
///     a lookup path that grew with the library would be felt on every page the window shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('looks up a hundred thousand tracks as fast as a whole-path map', () => { ... });
/// ```
#[test]
fn a_hundred_thousand_tracks_are_looked_up_as_fast_as_in_a_whole_path_map() {
    // Make the one invented library both comparisons share.
    let paths: Vec<PathBuf> = (0..TRACKS).map(track_path).collect();
    // Compare the facts maps in turns.
    let mut facts: FactArms = FactArms::new(paths.clone());
    assert_lookups_within(
        "facts: a hundred thousand tracks looked up in turns",
        &mut facts,
    );
    // Compare the measures maps in turns.
    let mut measures: MeasureArms = MeasureArms::new(paths);
    assert_lookups_within(
        "measures: a hundred thousand tracks looked up in turns",
        &mut measures,
    );
}
